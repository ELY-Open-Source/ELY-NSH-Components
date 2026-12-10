import { View } from "nsh";
import { TransferStatusTracker } from "ely/banking";
import { sample } from "../samples/banking";

/** 0509 TransferStatusTracker: a transfer on its way: its stop on a rail, a countdown to when it lands, a lamp while it moves and the reference to copy. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransferStatusTracker value={1} eta={Date.now() + 5400000} reference={sample.reference} />
      <TransferStatusTracker value={2} eta={Date.now() + 600000} reference={sample.reference} variant="numbered" />
    </View>
  );
}
