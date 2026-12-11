import { View } from "nsh";
import { DispatchQueue } from "ely/gov";
import { sample } from "../samples/gov";

/** 2490 DispatchQueue: the calls waiting for a unit: how many wait, the order to sort them in, and each call with priority, type, address and wait, to take. */
export function Demo() {
  return (
    <View class="gap-6">
      <DispatchQueue calls={sample.waiting_calls} />
      <DispatchQueue calls={sample.waiting_calls} variant="bare" />
    </View>
  );
}
