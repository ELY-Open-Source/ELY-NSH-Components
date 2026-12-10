import { View } from "nsh";
import { ActivityZones } from "ely/home";

/** 1552 ActivityZones: the zone a camera watches for motion, framed on its picture, and how keen it is. */
export function Demo() {
  return (
    <View class="gap-6">
      <ActivityZones src="asset:/gallery/assets/panel.png" zone={[0.1, 0.3, 0.5, 0.5]} />
      <ActivityZones src="asset:/gallery/assets/take1.png" zone={[0.2, 0.2, 0.6, 0.4]} variant="plain" />
    </View>
  );
}
