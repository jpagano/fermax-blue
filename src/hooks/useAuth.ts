import { invoke } from "@tauri-apps/api/core";
import { useCallback, useState } from "react";
import { getErrorMessage } from "../lib/errorHandler";
import type { Credentials } from "../types";

export function useAuth() {
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [isAuthenticated, setIsAuthenticated] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const login = useCallback(async (user: string, pass: string) => {
    setIsLoading(true);
    setError(null);
    try {
      await invoke("login", { username: user, password: pass });
      setIsAuthenticated(true);
      return true;
    } catch (err) {
      const errorMessage = getErrorMessage(err);
      setError(errorMessage);
      setIsAuthenticated(false);
      return false;
    } finally {
      setIsLoading(false);
    }
  }, []);

  const logout = useCallback(async () => {
    setIsAuthenticated(false);
    setUsername("");
    setPassword("");
    setError(null);
    try {
      await invoke("delete_credentials");
    } catch (err) {
      console.error("Failed to delete credentials:", err);
    }
  }, []);

  const loadSavedCredentials = useCallback(async () => {
    try {
      const result = await invoke<Credentials | null>("load_credentials");
      if (result) {
        setUsername(result.username);
        setPassword(result.password);
        return result;
      }
    } catch (err) {
      console.log("No saved credentials found");
    }
    return null;
  }, []);

  return {
    username,
    password,
    setUsername,
    setPassword,
    isAuthenticated,
    isLoading,
    error,
    login,
    logout,
    loadSavedCredentials,
    setError,
  };
}
