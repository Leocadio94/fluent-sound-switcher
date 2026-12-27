import { useCallback, useEffect, useState } from "react";

import {
  loadMicMuteAll,
  loadMicMuteCallShortcut,
  loadMicMuteOnLock,
  loadMicMuteSound,
  saveMicMuteAll,
  saveMicMuteCallShortcut,
  saveMicMuteOnLock,
  saveMicMuteSound,
} from "../lib/config";

interface UseMicMute {
  allDevices: boolean;
  setAllDevices: (value: boolean) => void;
  callShortcut: boolean;
  setCallShortcut: (value: boolean) => void;
  sound: boolean;
  setSound: (value: boolean) => void;
  onLock: boolean;
  setOnLock: (value: boolean) => void;
}

/**
 * How the microphone mute behaves. The backend keeps re-reading the flags, so
 * saving is all it takes to apply them.
 */
export function useMicMute(): UseMicMute {
  const [allDevices, setAllDevicesState] = useState(false);
  const [callShortcut, setCallShortcutState] = useState(false);
  const [sound, setSoundState] = useState(false);
  const [onLock, setOnLockState] = useState(false);

  useEffect(() => {
    void loadMicMuteAll().then(setAllDevicesState);
    void loadMicMuteCallShortcut().then(setCallShortcutState);
    void loadMicMuteSound().then(setSoundState);
    void loadMicMuteOnLock().then(setOnLockState);
  }, []);

  const setAllDevices = useCallback((value: boolean) => {
    setAllDevicesState(value);
    void saveMicMuteAll(value);
  }, []);

  const setCallShortcut = useCallback((value: boolean) => {
    setCallShortcutState(value);
    void saveMicMuteCallShortcut(value);
  }, []);

  const setSound = useCallback((value: boolean) => {
    setSoundState(value);
    void saveMicMuteSound(value);
  }, []);

  const setOnLock = useCallback((value: boolean) => {
    setOnLockState(value);
    void saveMicMuteOnLock(value);
  }, []);

  return {
    allDevices,
    setAllDevices,
    callShortcut,
    setCallShortcut,
    sound,
    setSound,
    onLock,
    setOnLock,
  };
}
