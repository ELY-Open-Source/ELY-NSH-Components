import { View } from "nsh";
import { DoorOpenDiagram } from "ely/car";

/** 1632 DoorOpenDiagram: the car from above, a lamp at the bonnet, each door and the boot that lights while it is open, and a count of the open ones. */
export function Demo() {
  return (
    <View class="gap-6">
      <DoorOpenDiagram open={[2, 5]} />
      <DoorOpenDiagram open={[]} variant="signal" />
    </View>
  );
}
