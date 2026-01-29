import { DeviceInfo } from "@/components/device-info";
import { DeviceSelector } from "@/components/device-selector";
import { DoorsList } from "@/components/doors-list";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { useApp } from "@/contexts/app-context";

export function Dashboard() {
  const {
    state: { isLoading, error },
    actions: { callF1, logout },
    meta: { selectedPairing },
  } = useApp();

  return (
    <main className="min-h-screen p-4 flex items-center justify-center">
      <div className="w-full max-w-4xl mx-auto space-y-6">
        <div className="flex items-center justify-between mb-6">
          <h1 className="text-3xl font-bold">Fermax Blue</h1>
          <Button variant="outline" onClick={logout}>
            Logout
          </Button>
        </div>

        {error && (
          <Alert variant="destructive">
            <AlertDescription>{error}</AlertDescription>
          </Alert>
        )}

        <DeviceSelector />

        <DeviceInfo />

        <DoorsList />

        {selectedPairing && (
          <div className="pt-4 border-t border-border">
            <Button onClick={callF1} disabled={isLoading} variant="outline">
              Call F1
            </Button>
          </div>
        )}
      </div>
    </main>
  );
}
