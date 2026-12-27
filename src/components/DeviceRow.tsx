import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  Body1,
  Slider,
  Spinner,
  Tooltip,
  makeStyles,
  mergeClasses,
  sliderCSSVars,
  tokens,
} from "@fluentui/react-components";
import {
  BluetoothConnectedRegular,
  BluetoothDisabledRegular,
  BluetoothRegular,
  CheckmarkCircleFilled,
  ChevronDownRegular,
  ChevronUpRegular,
  MicRegular,
  PlugDisconnectedRegular,
  Speaker0Regular,
  Speaker2Regular,
  SpeakerMuteRegular,
  StarFilled,
  StarRegular,
} from "@fluentui/react-icons";

import type { DeviceVolume } from "../hooks/useVolume";
import type { AudioDevice } from "../lib/tauri";
import { railFill, selectedFill, subtleHover } from "../theme/acrylicTint";

/**
 * `full` is the main window's list (bordered card, active badge, favorite
 * star); `compact` is the tray flyout (dense row, checkmark only). They used to
 * be two hand-rolled copies of the same markup and near-identical `makeStyles`
 * blocks in `DeviceList` and `Flyout`.
 */
export type DeviceRowVariant = "full" | "compact";

const useStyles = makeStyles({
  // The frame lives on the outer container so the optional volume row sits
  // inside the same card as the device name.
  frame: {
    display: "flex",
    flexDirection: "column",
    borderRadius: tokens.borderRadiusLarge,
  },
  frameFull: {
    border: `${tokens.strokeWidthThin} solid ${tokens.colorNeutralStroke2}`,
    backgroundColor: tokens.colorNeutralBackground1,
  },
  // The current device is a subtle brand fill plus a small pill on the left,
  // the way Windows 11 marks the selected entry; the brand outline it used to
  // have is gone.
  frameActive: {
    backgroundColor: tokens.colorBrandBackground2,
  },
  header: {
    position: "relative",
    display: "flex",
    alignItems: "center",
    gap: tokens.spacingHorizontalS,
  },
  headerActive: {
    "::before": {
      content: '""',
      position: "absolute",
      left: "2px",
      top: "50%",
      transform: "translateY(-50%)",
      width: "3px",
      height: "16px",
      borderRadius: tokens.borderRadiusCircular,
      backgroundColor: tokens.colorCompoundBrandBackground,
    },
  },
  frameActiveCompact: {
    backgroundColor: selectedFill,
  },
  headerFull: {
    paddingRight: tokens.spacingHorizontalS,
  },
  button: {
    display: "flex",
    alignItems: "center",
    flexGrow: 1,
    minWidth: 0,
    border: "none",
    background: "none",
    color: tokens.colorNeutralForeground1,
    font: "inherit",
    textAlign: "left",
    cursor: "pointer",
    borderRadius: tokens.borderRadiusLarge,
    ":disabled": { cursor: "default", opacity: 0.6 },
    // Custom buttons lose the default focus ring once `border` is cleared, so
    // put a visible one back for keyboard users.
    ":focus-visible": {
      outline: `${tokens.strokeWidthThick} solid ${tokens.colorStrokeFocus2}`,
      outlineOffset: "-2px",
    },
  },
  buttonFull: {
    gap: tokens.spacingHorizontalM,
    padding: `${tokens.spacingVerticalS} ${tokens.spacingHorizontalM}`,
  },
  buttonCompact: {
    gap: tokens.spacingHorizontalS,
    width: "100%",
    boxSizing: "border-box",
    padding: `${tokens.spacingVerticalSNudge} ${tokens.spacingHorizontalS}`,
    borderRadius: tokens.borderRadiusMedium,
    // Translucent, so it reads the same over the solid card and over Acrylic.
    ":hover": { backgroundColor: subtleHover },
  },
  icon: {
    color: tokens.colorNeutralForeground3,
    flexShrink: 0,
  },
  iconFull: { fontSize: "20px" },
  iconCompact: { fontSize: "18px" },
  // Small transport badge beside the name: the speaker/mic icon says the
  // direction, this says where the audio comes from.
  btBadge: {
    color: tokens.colorNeutralForeground3,
    flexShrink: 0,
    fontSize: "14px",
  },
  name: {
    flexGrow: 1,
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
  },
  nameCompact: { fontSize: tokens.fontSizeBase300 },
  check: { color: tokens.colorBrandForeground1, flexShrink: 0 },
  // The active row shows a check where the others show a chevron button. They
  // have to occupy the same box or the two columns do not line up down the
  // list.
  slot: {
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
    flexShrink: 0,
    width: "28px",
    height: "28px",
    fontSize: "18px",
  },
  star: {
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
    flexShrink: 0,
    width: "32px",
    height: "32px",
    padding: 0,
    border: "none",
    background: "none",
    borderRadius: tokens.borderRadiusMedium,
    cursor: "pointer",
    fontSize: "20px",
    color: tokens.colorNeutralForeground3,
    ":hover": {
      backgroundColor: subtleHover,
      color: tokens.colorNeutralForeground1,
    },
    ":focus-visible": {
      outline: `${tokens.strokeWidthThick} solid ${tokens.colorStrokeFocus2}`,
    },
  },
  starActive: { color: tokens.colorPaletteMarigoldForeground1 },
  // A device that is present but cannot be selected right now: dimmed, and
  // labelled, so it is clear why clicking does nothing.
  unavailable: {
    opacity: 0.55,
  },
  stateLabel: {
    display: "flex",
    alignItems: "center",
    gap: tokens.spacingHorizontalXXS,
    flexShrink: 0,
    color: tokens.colorNeutralForeground3,
    fontSize: tokens.fontSizeBase200,
    paddingRight: tokens.spacingHorizontalXS,
  },
  chevron: {
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
    flexShrink: 0,
    width: "28px",
    height: "28px",
    padding: 0,
    border: "none",
    background: "none",
    borderRadius: tokens.borderRadiusMedium,
    cursor: "pointer",
    fontSize: "16px",
    color: tokens.colorNeutralForeground3,
    ":hover": {
      backgroundColor: subtleHover,
      color: tokens.colorNeutralForeground1,
    },
    ":focus-visible": {
      outline: `${tokens.strokeWidthThick} solid ${tokens.colorStrokeFocus2}`,
    },
  },

  // The volume row sits under the device name, indented to line up with it.
  volumeRow: {
    display: "flex",
    alignItems: "center",
    gap: tokens.spacingHorizontalXS,
    padding: `0 ${tokens.spacingHorizontalS} ${tokens.spacingVerticalXS} ${tokens.spacingHorizontalM}`,
  },
  volumeRowCompact: {
    padding: `0 ${tokens.spacingHorizontalS} ${tokens.spacingVerticalXXS}`,
  },
  muteButton: {
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
    flexShrink: 0,
    width: "28px",
    height: "28px",
    padding: 0,
    border: "none",
    background: "none",
    borderRadius: tokens.borderRadiusMedium,
    cursor: "pointer",
    fontSize: "16px",
    color: tokens.colorNeutralForeground3,
    ":hover": {
      backgroundColor: subtleHover,
      color: tokens.colorNeutralForeground1,
    },
    ":focus-visible": {
      outline: `${tokens.strokeWidthThick} solid ${tokens.colorStrokeFocus2}`,
    },
  },
  muteButtonActive: { color: tokens.colorPaletteRedForeground1 },
  slider: {
    flexGrow: 1,
    minWidth: 0,
    [sliderCSSVars.sliderRailColorVar]: railFill,
  },
  // Sized and padded to land in the same column as the star above it, so the
  // row has a straight trailing edge.
  level: {
    minWidth: "32px",
    textAlign: "center",
    fontVariantNumeric: "tabular-nums",
    fontSize: tokens.fontSizeBase200,
    color: tokens.colorNeutralForeground3,
  },
});

interface DeviceRowProps {
  device: AudioDevice;
  variant: DeviceRowVariant;
  onSwitch: (device: AudioDevice) => void;
  /** True while *this* device is being switched to. */
  busy?: boolean;
  /** Omit to hide the star (the flyout has no favorite editing). */
  favorite?: boolean;
  onToggleFavorite?: (device: AudioDevice) => void;
  /** Omit both to hide the volume row entirely. */
  volume?: DeviceVolume;
  onVolumeChange?: (device: AudioDevice, level: number) => void;
  onToggleMute?: (device: AudioDevice) => void;
  /** Connection state of the paired Bluetooth device behind this endpoint. */
  btConnected?: boolean;
  /** True while the Bluetooth connect/disconnect request is in flight. */
  btBusy?: boolean;
  /** Omit to hide the Bluetooth toggle (the flyout has no BT control). */
  onToggleBluetooth?: (device: AudioDevice) => void;
}

export default function DeviceRow({
  device,
  variant,
  onSwitch,
  busy = false,
  favorite,
  onToggleFavorite,
  volume,
  onVolumeChange,
  onToggleMute,
  btConnected,
  btBusy = false,
  onToggleBluetooth,
}: DeviceRowProps) {
  const styles = useStyles();
  const { t } = useTranslation();
  const full = variant === "full";
  const Icon = device.direction === "output" ? Speaker2Regular : MicRegular;
  const available = device.state === "active";

  // The volume worth reaching for is almost always the one on the device
  // actually in use, so that row keeps its slider open; the rest expand on
  // demand, which keeps the list compact.
  const [expanded, setExpanded] = useState(false);
  // An unplugged endpoint has no volume to show or set.
  const volumeAvailable =
    available && volume !== undefined && onVolumeChange !== undefined;
  const showVolume = volumeAvailable && (device.isDefault || expanded);
  const percent = Math.round((volume?.level ?? 0) * 100);
  const MuteIcon = volume?.muted
    ? SpeakerMuteRegular
    : percent === 0
      ? Speaker0Regular
      : Speaker2Regular;

  return (
    <div
      className={mergeClasses(
        styles.frame,
        full && styles.frameFull,
        device.isDefault && styles.frameActive,
        device.isDefault && !full && styles.frameActiveCompact,
        !available && styles.unavailable,
      )}
    >
      <div
        className={mergeClasses(
          styles.header,
          full && styles.headerFull,
          device.isDefault && styles.headerActive,
        )}
      >
        <button
          type="button"
          // The flyout moves between these with the arrow keys.
          data-nav=""
          disabled={busy || !available}
          // Communicates "this is the current default" to assistive tech, which
          // previously only had the colour and the badge to go on.
          aria-current={device.isDefault ? "true" : undefined}
          className={mergeClasses(
            styles.button,
            full ? styles.buttonFull : styles.buttonCompact,
          )}
          onClick={() => onSwitch(device)}
        >
          <Icon
            className={mergeClasses(
              styles.icon,
              full ? styles.iconFull : styles.iconCompact,
            )}
          />
          {device.isBluetooth && <BluetoothRegular className={styles.btBadge} />}
          {full ? (
            <Body1 className={styles.name}>{device.name}</Body1>
          ) : (
            <span className={mergeClasses(styles.name, styles.nameCompact)}>
              {device.name}
            </span>
          )}
          {!full && device.isDefault && (
            <CheckmarkCircleFilled className={styles.check} />
          )}
        </button>

        {full && !available && (
          <span className={styles.stateLabel}>
            <PlugDisconnectedRegular />
            {t(`devices.states.${device.state}`)}
          </span>
        )}

        {full && available && (busy || device.isDefault) && (
          <span className={styles.slot}>
            {busy ? (
              <Spinner size="tiny" />
            ) : (
              // A discreet check rather than a labelled badge: the brand fill
              // and the pill already say "active", but colour alone does not
              // carry for everyone.
              <CheckmarkCircleFilled
                className={styles.check}
                aria-label={t("common.active")}
              />
            )}
          </span>
        )}

        {volumeAvailable && !device.isDefault && (
          <Tooltip
            content={expanded ? t("volume.hide") : t("volume.show")}
            relationship="label"
          >
            <button
              type="button"
              aria-expanded={expanded}
              className={styles.chevron}
              onClick={() => setExpanded((open) => !open)}
            >
              {expanded ? <ChevronUpRegular /> : <ChevronDownRegular />}
            </button>
          </Tooltip>
        )}

        {full &&
          device.isBluetooth &&
          onToggleBluetooth &&
          device.btMac && (
            <Tooltip
              content={
                btConnected
                  ? t("bluetooth.disconnect")
                  : t("bluetooth.connect")
              }
              relationship="label"
            >
              <button
                type="button"
                aria-pressed={btConnected}
                className={styles.star}
                onClick={() => onToggleBluetooth(device)}
              >
                {btBusy ? (
                  <Spinner size="tiny" />
                ) : btConnected ? (
                  <BluetoothConnectedRegular />
                ) : (
                  <BluetoothDisabledRegular />
                )}
              </button>
            </Tooltip>
          )}

        {full && favorite !== undefined && onToggleFavorite && (
          <Tooltip
            content={
              favorite ? t("devices.removeFromCycle") : t("devices.addToCycle")
            }
            relationship="label"
          >
            <button
              type="button"
              aria-pressed={favorite}
              className={mergeClasses(styles.star, favorite && styles.starActive)}
              onClick={() => onToggleFavorite(device)}
            >
              {favorite ? <StarFilled /> : <StarRegular />}
            </button>
          </Tooltip>
        )}
      </div>

      {showVolume && volume && onVolumeChange && (
        <div
          className={mergeClasses(
            styles.volumeRow,
            !full && styles.volumeRowCompact,
          )}
        >
          {onToggleMute && (
            <Tooltip
              content={volume.muted ? t("volume.unmute") : t("volume.mute")}
              relationship="label"
            >
              <button
                type="button"
                aria-pressed={volume.muted}
                className={mergeClasses(
                  styles.muteButton,
                  volume.muted && styles.muteButtonActive,
                )}
                onClick={() => onToggleMute(device)}
              >
                <MuteIcon />
              </button>
            </Tooltip>
          )}
          <Slider
            className={styles.slider}
            size="small"
            min={0}
            max={100}
            value={percent}
            aria-label={t("volume.label", { name: device.name })}
            onChange={(_, data) => onVolumeChange(device, data.value / 100)}
          />
          <span className={styles.level}>{percent}</span>
        </div>
      )}
    </div>
  );
}
