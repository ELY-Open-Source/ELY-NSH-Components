import { View } from "nsh";
import { SeatAudioZone } from "ely/car";

/** 1659 SeatAudioZone: which seats hear the music, a latching key for each seat, and the level for the zone. */
export function Demo() {
  return (
    <View class="gap-6">
      <SeatAudioZone seats={[0, 1]} volume={0.6} />
      <SeatAudioZone seats={[2, 3]} volume={0.3} variant="meter" />
    </View>
  );
}
