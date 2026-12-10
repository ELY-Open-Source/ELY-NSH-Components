import { signal, View } from "nsh";
import { ExitIntentOffer } from "ely/commerce";
import { Button } from "ely/ui";
import { sample } from "../samples/commerce";

/** 0683 ExitIntentOffer: an offer as the shopper turns to leave: a dialog with the cut, the code to copy, an email box to save it and a no-thanks key. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.exit_open} onPress={() => open.set(true)} />
      <ExitIntentOffer open={open()} code={sample.coupon} percent={10} onSave={() => open.set(false)} onClose={() => open.set(false)} />
    </View>
  );
}
