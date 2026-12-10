import { signal, View } from "nsh";
import { OrderConfirmSheet } from "ely/finance";
import { Button } from "ely/ui";
import { sample } from "../samples/finance";

/** 0385 OrderConfirmSheet: the order's terms on a bottom sheet for a last look; holding the send key sends it, cancel or a swipe down drops it. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.review} onPress={() => open.set(true)} />
      <OrderConfirmSheet open={open()} terms={sample.confirm_terms} warning={sample.confirm_warning} onClose={() => open.set(false)} onConfirm={() => open.set(false)} />
    </View>
  );
}
