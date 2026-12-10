import { View } from "nsh";
import { LocalApiToggle } from "ely/home";
import { sample } from "../samples/home";

/** 1614 LocalApiToggle: the hub's local API: a switch to open it on the home network, and the address with a sample call to copy. */
export function Demo() {
  return (
    <View class="gap-6">
      <LocalApiToggle checked sample={sample.api_sample} />
      <LocalApiToggle sample={sample.api_sample} variant="bare" />
    </View>
  );
}
