import {
  Card,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { useApp } from "@/contexts/app-context";

export function DeviceInfo() {
  const {
    meta: { selectedPairing: pairing },
  } = useApp();

  if (!pairing) {
    return null;
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>{pairing.tag}</CardTitle>
        <CardDescription>Device ID: {pairing.deviceId}</CardDescription>
        {pairing.address && (
          <CardDescription>Address: {pairing.address}</CardDescription>
        )}
      </CardHeader>
    </Card>
  );
}
