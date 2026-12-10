import { View } from "nsh";
import { RangeDisplay } from "ely/car";

/** 1618 RangeDisplay: how far the car goes on what is left, in big digits over a bar of the charge. */
export function Demo() {
  return (
    <View class="gap-6">
      <RangeDisplay range={342} charge={68} />
      <RangeDisplay range={48} charge={12} variant="cells" />
    </View>
  );
}
