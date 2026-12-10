import { View } from "nsh";
import { SignatureCapture } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0783 SignatureCapture: the recipient signs on the glass, prints their name, and the signature is kept once there is ink and a name. */
export function Demo() {
  return (
    <View class="gap-6">
      <SignatureCapture recipient={sample.recipient} />
      <SignatureCapture recipient="" variant="grid" size="large" />
    </View>
  );
}
