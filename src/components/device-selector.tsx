import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useApp } from "@/contexts/app-context";

export function DeviceSelector() {
  const {
    actions: { selectPairing },
    meta: { pairings, selectedPairing },
  } = useApp();

  if (pairings.length <= 1) {
    return null;
  }

  return (
    <div className="space-y-2">
      <Label htmlFor="pairing-select" className="text-sm font-medium">
        Select Device:
      </Label>
      <Select value={selectedPairing?.id || ""} onValueChange={selectPairing}>
        <SelectTrigger id="pairing-select" className="w-full">
          <SelectValue placeholder="Select a device" />
        </SelectTrigger>
        <SelectContent>
          {pairings.map((pairing) => (
            <SelectItem key={pairing.id} value={pairing.id}>
              {pairing.tag} ({pairing.deviceId})
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
