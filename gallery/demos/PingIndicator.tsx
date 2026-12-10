import { View } from "nsh";
import { PingIndicator } from "ely/game";

/** 2137 PingIndicator: the connection: bars for its quality, the round trip in milliseconds, and the packets being lost. */
export function Demo() {
  return (
    <View class="gap-6">
      <PingIndicator ms={28} loss={0} />
      <PingIndicator ms={164} loss={3.2} variant="ink" />
    </View>
  );
}
