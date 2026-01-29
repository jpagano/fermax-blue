import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { useApp } from "@/contexts/app-context";

export function DoorsList() {
  const {
    state: { visibleDoors, isLoading },
    actions: { openDoor },
  } = useApp();

  return (
    <Card>
      <CardHeader>
        <CardTitle>Doors</CardTitle>
      </CardHeader>
      <CardContent>
        {visibleDoors.length === 0 ? (
          <p className="text-muted-foreground">No doors available</p>
        ) : (
          <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-4">
            {visibleDoors.map((door, index) => (
              <Button
                key={`${door.accessId.block}-${door.accessId.subblock}-${door.accessId.number}`}
                onClick={() => openDoor(door)}
                disabled={isLoading}
                className="bg-foreground text-background h-20 text-lg"
              >
                {door.title || `Door ${index + 1}`}
              </Button>
            ))}
          </div>
        )}
      </CardContent>
    </Card>
  );
}
