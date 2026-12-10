import { View } from "nsh";
import { RoutineCard } from "ely/home";

/** 1592 RoutineCard: one routine on a card: its name, what it does, when it runs next, its trigger tag, a chip to turn it on, and a key to run it now. */
export function Demo() {
  return (
    <View class="gap-6">
      <RoutineCard name="Bedtime" summary="Locks doors, dims the hall, arms night mode" next="Tonight 22:30" trigger="Time" pressed />
      <RoutineCard name="Leaving home" summary="Lights off, heating to eco" next="When the last person leaves" trigger="Location" variant="rail" />
    </View>
  );
}
