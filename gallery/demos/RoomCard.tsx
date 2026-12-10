import { View } from "nsh";
import { RoomCard } from "ely/home";

/** 1521 RoomCard: one room on a card: the temperature above its name, how many devices run, a switch for all its lights, and a key to open it. */
export function Demo() {
  return (
    <View class="gap-6">
      <RoomCard name="Kitchen" temperature="21.5 °C" devices={4} checked />
      <RoomCard name="Bedroom" temperature="19.0 °C" devices={1} variant="rail" />
    </View>
  );
}
