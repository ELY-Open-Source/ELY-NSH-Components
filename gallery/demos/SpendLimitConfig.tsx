import { View } from "nsh";
import { SpendLimitConfig } from "ely/saas";

/** 1117 SpendLimitConfig: a cap on monthly spend: a switch to turn it on, the cap dragged on a slider, what happens on reaching it, and this month's spend on a lamp bar against the cap. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpendLimitConfig spent={642} max={5000} currency="USD" />
      <SpendLimitConfig spent={2210} max={5000} currency="USD" variant="steps" />
    </View>
  );
}
