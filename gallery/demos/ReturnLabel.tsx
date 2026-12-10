import { View } from "nsh";
import { ReturnLabel } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0652 ReturnLabel: the label to send a return back: a code to show at the drop-off, the return address, a print key and how long is left to send it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReturnLabel code={sample.return_code} carrier={sample.carrier} address={sample.return_address} deadline={Date.now() + 9 * 86400e3} />
      <ReturnLabel code={sample.return_code} carrier={sample.carrier} address={sample.return_address} deadline={Date.now() + 9 * 86400e3} variant="accent" />
    </View>
  );
}
