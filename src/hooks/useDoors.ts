import { invoke } from "@tauri-apps/api/core";
import { useCallback, useState } from "react";
import { getErrorMessage } from "../lib/errorHandler";
import type { AccessDoor, Pairing } from "../types";

export function useDoors() {
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const openDoor = useCallback(async (deviceId: string, door: AccessDoor) => {
    setIsLoading(true);
    setError(null);
    try {
      const result = await invoke<string>("open_door", {
        deviceId,
        accessId: door.accessId,
      });
      return { success: true, message: result };
    } catch (err) {
      const errorMessage = getErrorMessage(err);
      setError(errorMessage);
      return { success: false, message: errorMessage };
    } finally {
      setIsLoading(false);
    }
  }, []);

  const callF1 = useCallback(async (deviceId: string) => {
    setIsLoading(true);
    setError(null);
    try {
      const result = await invoke<string>("call_f1", { deviceId });
      return { success: true, message: result };
    } catch (err) {
      const errorMessage = getErrorMessage(err);
      setError(errorMessage);
      return { success: false, message: errorMessage };
    } finally {
      setIsLoading(false);
    }
  }, []);

  const getVisibleDoors = useCallback(
    (pairing: Pairing | null): AccessDoor[] => {
      if (!pairing || !pairing.accessDoorMap) {
        return [];
      }
      return Object.values(pairing.accessDoorMap).filter(
        (door) => door.visible,
      );
    },
    [],
  );

  return {
    isLoading,
    error,
    openDoor,
    callF1,
    getVisibleDoors,
    setError,
  };
}
