import { useAuth } from "@/hooks/useAuth";
import { useDoors } from "@/hooks/useDoors";
import { usePairings } from "@/hooks/usePairings";
import type { AccessDoor } from "@/types";
import { createContext, use, useCallback, useEffect, useMemo } from "react";

interface AppState {
  isAuthenticated: boolean;
  isLoading: boolean;
  error: string | null;
  visibleDoors: AccessDoor[];
}

interface AppActions {
  login: () => Promise<void>;
  logout: () => Promise<void>;
  openDoor: (door: AccessDoor) => Promise<void>;
  callF1: () => Promise<void>;
  selectPairing: (pairingId: string) => void;
}

interface AppMeta {
  username: string;
  password: string;
  setUsername: (value: string) => void;
  setPassword: (value: string) => void;
  pairings: ReturnType<typeof usePairings>["pairings"];
  selectedPairing: ReturnType<typeof usePairings>["selectedPairing"];
}

interface AppContextValue {
  state: AppState;
  actions: AppActions;
  meta: AppMeta;
}

const AppContext = createContext<AppContextValue | null>(null);

export function AppProvider({ children }: { children: React.ReactNode }) {
  const auth = useAuth();
  const pairings = usePairings();
  const doors = useDoors();

  useEffect(() => {
    const initializeAuth = async () => {
      const credentials = await auth.loadSavedCredentials();
      if (credentials) {
        const success = await auth.login(
          credentials.username,
          credentials.password,
        );
        if (success) {
          await pairings.loadPairings();
        }
      }
    };
    initializeAuth();
  }, []);

  const visibleDoors = useMemo(
    () => doors.getVisibleDoors(pairings.selectedPairing),
    [doors.getVisibleDoors, pairings.selectedPairing],
  );

  const error = useMemo(
    () => auth.error || pairings.error || doors.error,
    [auth.error, pairings.error, doors.error],
  );

  const isLoading = useMemo(
    () => auth.isLoading || doors.isLoading,
    [auth.isLoading, doors.isLoading],
  );

  const handleLogin = useCallback(async () => {
    const success = await auth.login(auth.username, auth.password);
    if (success) {
      await pairings.loadPairings();
    }
  }, [auth, pairings]);

  const handleLogout = useCallback(async () => {
    await auth.logout();
    pairings.clearPairings();
  }, [auth, pairings]);

  const handleOpenDoor = useCallback(
    async (door: AccessDoor) => {
      if (!pairings.selectedPairing) return;
      const result = await doors.openDoor(
        pairings.selectedPairing.deviceId,
        door,
      );
      if (result.success) {
        alert(`Door opened successfully: ${result.message}`);
      }
    },
    [pairings.selectedPairing, doors],
  );

  const handleCallF1 = useCallback(async () => {
    if (!pairings.selectedPairing) return;
    const result = await doors.callF1(pairings.selectedPairing.deviceId);
    if (result.success) {
      alert(`F1 called successfully: ${result.message}`);
    }
  }, [pairings.selectedPairing, doors]);

  const contextValue = useMemo<AppContextValue>(
    () => ({
      state: {
        isAuthenticated: auth.isAuthenticated,
        isLoading,
        error,
        visibleDoors,
      },
      actions: {
        login: handleLogin,
        logout: handleLogout,
        openDoor: handleOpenDoor,
        callF1: handleCallF1,
        selectPairing: pairings.selectPairing,
      },
      meta: {
        username: auth.username,
        password: auth.password,
        setUsername: auth.setUsername,
        setPassword: auth.setPassword,
        pairings: pairings.pairings,
        selectedPairing: pairings.selectedPairing,
      },
    }),
    [
      auth.isAuthenticated,
      auth.username,
      auth.password,
      auth.setUsername,
      auth.setPassword,
      isLoading,
      error,
      visibleDoors,
      handleLogin,
      handleLogout,
      handleOpenDoor,
      handleCallF1,
      pairings.pairings,
      pairings.selectedPairing,
      pairings.selectPairing,
    ],
  );

  return (
    <AppContext.Provider value={contextValue}>{children}</AppContext.Provider>
  );
}

export function useApp() {
  const context = use(AppContext);
  if (!context) {
    throw new Error("useApp must be used within AppProvider");
  }
  return context;
}
