import { View } from "nsh";
import { EPrescribeForm } from "ely/medical";
import { sample } from "../samples/medical";

/** 0899 EPrescribeForm: writing an electronic prescription: the medicine found by name, quantity, how often and for how many days, the directions read back as they are built, whether a generic may be given, and a key to send. */
export function Demo() {
  return (
    <View class="gap-6">
      <EPrescribeForm drugs={sample.meds} />
      <EPrescribeForm drugs={sample.meds} variant="bare" />
    </View>
  );
}
