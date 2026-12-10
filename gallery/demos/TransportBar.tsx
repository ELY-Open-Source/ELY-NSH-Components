import { View } from "nsh";
import { TransportBar } from "ely/audio";

/** 1285 TransportBar: the transport across the top: play, stop and record keys, the tape position, the tempo with a tap key, and the click on or off. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransportBar position={1284} tempo={124} pressed />
      <TransportBar position={0} tempo={92} playing variant="strip" />
    </View>
  );
}
