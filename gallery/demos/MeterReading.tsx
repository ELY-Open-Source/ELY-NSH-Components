import { View } from "nsh";
import { MeterReading } from "ely/industry";

/** 2221 MeterReading: a meter to read on a round: the last reading on segments, the new reading to enter, how much it moved, and a key to save it. */
export function Demo() {
  return (
    <View class="gap-6">
      <MeterReading tag="FQ-12 Water" previous={18406.5} unit="m³" />
      <MeterReading tag="EQ-3 Power" previous={482119.2} unit="kWh" variant="lcd" />
    </View>
  );
}
