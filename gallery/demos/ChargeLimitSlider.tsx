import { View } from "nsh";
import { ChargeLimitSlider } from "ely/car";

/** 1692 ChargeLimitSlider: how full to charge: the limit to drag from 50 to 100, the charge now against it, and why 80 suits daily use. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargeLimitSlider limit={80} charge={0.5} />
      <ChargeLimitSlider limit={100} charge={0.62} variant="steps" />
    </View>
  );
}
