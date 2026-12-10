import { View } from "nsh";
import { TelltaleBar } from "ely/car";

/** 1621 TelltaleBar: the warning lamps across the cluster foot, the lit ones bright, with a count of the warnings on. */
export function Demo() {
  return (
    <View class="gap-6">
      <TelltaleBar lit={[0, 3]} />
      <TelltaleBar lit={[]} variant="accent" />
    </View>
  );
}
