import { View } from "nsh";
import { SavedCardSelector } from "ely/banking";
import { sample } from "../samples/banking";

/** 0534 SavedCardSelector: a saved card picked from a menu, the chosen card's masked number in a window with its expiry tag. */
export function Demo() {
  return (
    <View class="gap-6">
      <SavedCardSelector cards={sample.methods} expiries={sample.method_expiries} />
      <SavedCardSelector cards={sample.methods} expiries={sample.method_expiries} variant="quiet" size="small" />
    </View>
  );
}
