import React, { useCallback, useEffect, useRef, useState } from "react";
import ReactDOM from "react-dom/client";
import { FluentProvider } from "@fluentui/react-components";
import { getCurrentWindow } from "@tauri-apps/api/window";

import App from "./App";
import Overlay from "./views/Overlay";
import FlyoutHost from "./views/FlyoutHost";
import Banner from "./views/Banner";
import { useSystemTheme, type ThemePreference } from "./theme/useSystemTheme";
import { useAccentTheme } from "./theme/useAccentTheme";
import {
  DEFAULT_WINDOW_MATERIAL,
  loadLanguage,
  loadTheme,
  loadTitleBarStyle,
  loadUseSystemAccent,
  loadWindowMaterial,
  saveTheme,
  saveTitleBarStyle,
  saveUseSystemAccent,
  saveWindowMaterial,
  type TitleBarStyle,
  type WindowMaterial,
} from "./lib/config";
import { setTitleBarStyle, setWindowMaterial } from "./lib/tauri";
import { useTauriEvent } from "./hooks/useTauriEvent";
import { applyMainWindowChrome, syncWindowTheme } from "./theme/windowChrome";
import i18n from "./i18n";
import "./styles.css";

/** Pins the document color-scheme so WebView2 doesn't auto-darken controls. */
function useColorScheme(isDark: boolean) {
  useEffect(() => {
    document.documentElement.style.colorScheme = isDark ? "dark" : "light";
  }, [isDark]);
}

interface WindowProps {
  themePref: ThemePreference;
  accent: boolean;
  titleBar: TitleBarStyle;
}

/** The main window's backdrop: the stored choice and what Windows really drew. */
interface MainChrome {
  material: WindowMaterial;
  applied: WindowMaterial;
  /** What the backend finally applied, when the first render stopped waiting. */
  settled?: Promise<WindowMaterial>;
}

const SOLID_CHROME: MainChrome = { material: "solid", applied: "solid" };

function Root({
  themePref: initialTheme,
  accent: initialAccent,
  titleBar: initialTitleBar,
  chrome,
}: WindowProps & { chrome: MainChrome }) {
  const [themePref, setThemePref] = useState<ThemePreference>(initialTheme);
  const [useSystemAccent, setUseSystemAccent] = useState(initialAccent);
  const [titleBarStyle, setTitleBar] = useState<TitleBarStyle>(initialTitleBar);
  const [material, setMaterial] = useState(chrome.material);
  const [appliedMaterial, setAppliedMaterial] = useState(chrome.applied);
  const themes = useAccentTheme(useSystemAccent);
  const { theme, isDark } = useSystemTheme(themePref, themes);
  useColorScheme(isDark);

  // Persist both: they used to live only in component state and reset to the
  // defaults on every launch.
  const changeTheme = useCallback((pref: ThemePreference) => {
    setThemePref(pref);
    void saveTheme(pref);
    void syncWindowTheme(pref);
  }, []);

  // `appliedMaterial`, not `material`, decides whether the page paints: the
  // window is transparent, so a backdrop the OS refused must not be assumed.
  // Replies can arrive out of order when the choice flips quickly; only the
  // latest request may set the applied material.
  const materialRequest = useRef(0);
  const changeMaterial = useCallback((value: WindowMaterial) => {
    const request = ++materialRequest.current;
    setMaterial(value);
    void saveWindowMaterial(value);
    void setWindowMaterial(value)
      .then((applied) => {
        if (request === materialRequest.current) setAppliedMaterial(applied);
      })
      .catch((e) => {
        console.error("could not change the window material", e);
        if (request === materialRequest.current) setAppliedMaterial("solid");
      });
  }, []);

  // A backdrop that arrived after the first render gave up waiting for it. A
  // choice made since then already holds the newer answer, so it is left alone.
  useEffect(() => {
    void chrome.settled?.then((late) => {
      if (materialRequest.current === 0) setAppliedMaterial(late);
    });
  }, [chrome]);

  const changeAccent = useCallback((value: boolean) => {
    setUseSystemAccent(value);
    void saveUseSystemAccent(value);
  }, []);

  // Applied live: the backend toggles the window decorations, so the choice
  // does not need a restart the way VS Code's does.
  const changeTitleBar = useCallback((value: TitleBarStyle) => {
    setTitleBar(value);
    void saveTitleBarStyle(value);
    void setTitleBarStyle(value).catch((e) =>
      console.error("could not change the title bar style", e),
    );
  }, []);

  return (
    <FluentProvider
      theme={theme}
      style={{
        height: "100vh",
        background: appliedMaterial === "solid" ? undefined : "transparent",
      }}
    >
      <App
        themePref={themePref}
        onThemePrefChange={changeTheme}
        useSystemAccent={useSystemAccent}
        onUseSystemAccentChange={changeAccent}
        titleBarStyle={titleBarStyle}
        onTitleBarStyleChange={changeTitleBar}
        windowMaterial={material}
        onWindowMaterialChange={changeMaterial}
        translucent={appliedMaterial !== "solid"}
        acrylic={appliedMaterial === "acrylic"}
      />
    </FluentProvider>
  );
}

interface Appearance {
  language: string | null;
  themePref: ThemePreference;
  accent: boolean;
}

/** The language, theme and accent choice, as the store holds them now. */
async function loadAppearance(): Promise<Appearance> {
  const [language, theme, accent] = await Promise.all([
    loadLanguage().catch(() => null),
    loadTheme().catch(() => null),
    loadUseSystemAccent().catch(() => true),
  ]);
  return { language, themePref: (theme ?? "system") as ThemePreference, accent };
}

/** Switches this webview's language; each window has its own i18n instance. */
async function applyLanguage(language: string | null) {
  if (language && language !== i18n.language) {
    await i18n.changeLanguage(language);
  }
}

/**
 * The event each auxiliary window receives when it is shown. The windows stay
 * suspended while hidden and miss anything changed in the main window, so they
 * re-read their appearance on it. `flyout-view` and not `flyout-opened`: only
 * the former is sent for the right-click menu too.
 */
const SHOWN_EVENT: Record<string, string> = {
  flyout: "flyout-view",
  banner: "banner-show",
  overlay: "overlay-state",
};

/**
 * Shared shell for the three transparent auxiliary windows. Each one resolves
 * the theme itself: they are separate webviews, so they cannot read the main
 * window's React state.
 */
function AuxWindow({
  themePref: initialTheme,
  accent: initialAccent,
  children,
}: WindowProps & { children: React.ReactNode }) {
  const [themePref, setThemePref] = useState(initialTheme);
  const [accent, setAccent] = useState(initialAccent);

  // The show events come in bursts (each is re-sent to cover a frozen
  // webview, and the volume OSD sends one per step): one read at a time.
  const reading = useRef(false);
  const reload = useCallback(() => {
    if (reading.current) return;
    reading.current = true;
    void loadAppearance()
      .then(async (next) => {
        await applyLanguage(next.language);
        setThemePref(next.themePref);
        setAccent(next.accent);
      })
      .finally(() => {
        reading.current = false;
      });
  }, []);
  useTauriEvent(SHOWN_EVENT[label] ?? "", reload, [reload]);

  const themes = useAccentTheme(accent);
  const { theme, isDark } = useSystemTheme(themePref, themes);
  useColorScheme(isDark);
  return (
    <FluentProvider theme={theme} style={{ background: "transparent" }}>
      {children}
    </FluentProvider>
  );
}

const label = getCurrentWindow().label;
// Lets CSS scope transparent/centered styling to the auxiliary windows only,
// so the global bundle doesn't shrink the main window.
document.documentElement.dataset.window = label;

function content(props: WindowProps, chrome: MainChrome) {
  switch (label) {
    case "overlay":
      return (
        <AuxWindow {...props}>
          <Overlay />
        </AuxWindow>
      );
    case "flyout":
      return (
        <AuxWindow {...props}>
          <FlyoutHost />
        </AuxWindow>
      );
    case "banner":
      return (
        <AuxWindow {...props}>
          <Banner />
        </AuxWindow>
      );
    default:
      return <Root {...props} chrome={chrome} />;
  }
}

/**
 * Reads the persisted language, theme and accent preference *before* the first
 * render.
 *
 * Language and theme used to live in component state only, so they reset on
 * every launch, and the auxiliary windows hardcoded "system" regardless of the
 * choice. Awaiting here costs one small file read and avoids a flash of the
 * wrong language or palette: the main window stays hidden until React reports
 * its first frame anyway.
 */
async function bootstrap() {
  const [{ language, themePref, accent }, titleBar, material] = await Promise.all([
    loadAppearance(),
    loadTitleBarStyle().catch(() => "custom" as TitleBarStyle),
    loadWindowMaterial().catch(() => DEFAULT_WINDOW_MATERIAL),
  ]);

  await applyLanguage(language);
  // No stored preference: still sync <html lang> with the default.
  document.documentElement.lang = i18n.language;

  const props: WindowProps = { themePref, accent, titleBar };

  // Before the first render, so the hidden main window already has its
  // backdrop when it is revealed. The auxiliary windows have none.
  let chrome = SOLID_CHROME;
  if (label === "main") {
    const { applied, settled } = await applyMainWindowChrome(
      props.themePref,
      material,
    );
    chrome = { material, applied, settled };
  }

  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>{content(props, chrome)}</React.StrictMode>,
  );
}

void bootstrap();
