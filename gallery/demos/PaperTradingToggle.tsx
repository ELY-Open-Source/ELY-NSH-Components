import { View } from "nsh";
import { PaperTradingToggle } from "ely/finance";

/** 0396 PaperTradingToggle: a rocker between paper and live trading; going live raises a warning banner and lights the live badge. */
export function Demo() {
  return (
    <View class="gap-6">
      <PaperTradingToggle />
      <PaperTradingToggle checked variant="ink" size="large" />
    </View>
  );
}
