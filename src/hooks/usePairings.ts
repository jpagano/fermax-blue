import { invoke } from "@tauri-apps/api/core";
import { useCallback, useRef, useState } from "react";
import { getErrorMessage } from "../lib/errorHandler";
import type { Pairing } from "../types";

export function usePairings() {
  const [pairings, setPairings] = useState<Pairing[]>([]);
  const [selectedPairing, setSelectedPairing] = useState<Pairing | null>(null);
  const [error, setError] = useState<string | null>(null);
  const pairingsRef = useRef<Pairing[]>([]);

  pairingsRef.current = pairings;

  const loadPairings = useCallback(async () => {
    try {
      const result = await invoke<Pairing[]>("get_pairings");
      setPairings(result);
      pairingsRef.current = result;
      if (result.length > 0) {
        setSelectedPairing(result[0]);
      }
      return result;
    } catch (err) {
      const errorMessage = getErrorMessage(err);
      setError(errorMessage);
      return [];
    }
  }, []);

  const selectPairing = useCallback((pairingId: string) => {
    const pairing = pairingsRef.current.find((p) => p.id === pairingId);
    setSelectedPairing(pairing || null);
  }, []);

  const clearPairings = useCallback(() => {
    setPairings([]);
    pairingsRef.current = [];
    setSelectedPairing(null);
  }, []);

  return {
    pairings,
    selectedPairing,
    error,
    loadPairings,
    selectPairing,
    clearPairings,
    setError,
  };
}
