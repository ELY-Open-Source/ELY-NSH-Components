import { View } from "nsh";
import { DeliveryNavigation } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0781 DeliveryNavigation: turn-by-turn to the next stop: the next turn scrolling on a dot display, the distance to it, the stop's address and window, and keys to call or mark arrival. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeliveryNavigation turns={sample.turns} distance="240" stop={sample.stop_addresses[0]} window={sample.window} />
      <DeliveryNavigation turns={sample.turns} distance="1200" stop={sample.stop_addresses[1]} window={sample.window} variant="paper" />
    </View>
  );
}
