import { View } from "nsh";
import { LngTerminal } from "ely/energy";
import { sample } from "../samples/energy";

/** 2411 LngTerminal: an LNG terminal: each storage tank's level on a dial, the send-out rate, the ship at the berth and how far its unloading has come. */
export function Demo() {
  return (
    <View class="gap-6">
      <LngTerminal tanks={sample.lng_tanks} levels={[64, 81, 37]} sendout="1180" ship={sample.lng_ship} unloaded={40} />
      <LngTerminal tanks={sample.lng_tanks} levels={[22, 18, 30]} sendout="420" ship={sample.lng_ship} unloaded={92} variant="meter" />
    </View>
  );
}
