import { View } from "nsh";
import { ExposureControls } from "ely/video";

/** 1446 ExposureControls: exposure: compensation in thirds of a stop, the metering mode, and a chip to lock the exposure. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExposureControls ev={-0.7} metering={0} />
      <ExposureControls ev={1} metering={2} variant="bar" />
    </View>
  );
}
