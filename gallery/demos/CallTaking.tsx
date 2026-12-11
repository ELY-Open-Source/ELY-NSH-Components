import { View } from "nsh";
import { CallTaking } from "ely/gov";
import { sample } from "../samples/gov";

/** 2491 CallTaking: taking an emergency call: the caller's number, the address, the incident type, the priority, whether anyone is hurt, and what was said. */
export function Demo() {
  return (
    <View class="gap-6">
      <CallTaking types={sample.call_types} />
      <CallTaking types={sample.call_types} variant="bare" />
    </View>
  );
}
