import { View } from "nsh";
import { QuoteHeader } from "ely/finance";
import { sample } from "../samples/finance";

/** 0361 QuoteHeader: an instrument's last price ticking with its change, the intraday trend drawing in and the session's open, high, low and volume. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuoteHeader symbol={sample.symbol} name={sample.company} values={[189.34, 1.27, 187.02, 190.12, 186.41, 52.18]} trend={[187.0, 187.6, 186.9, 188.2, 188.8, 189.34]} />
      <QuoteHeader symbol={sample.symbol} name={sample.company} values={[189.34, -0.84, 187.02, 190.12, 186.41, 52.18]} trend={[190.1, 189.2, 189.9, 188.4, 189.34]} variant="ink" size="small" />
    </View>
  );
}
