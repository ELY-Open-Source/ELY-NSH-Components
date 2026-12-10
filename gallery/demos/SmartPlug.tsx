import { View } from "nsh";
import { SmartPlug } from "ely/home";
import { sample } from "../samples/home";

/** 1509 SmartPlug: a smart plug: its power key, the draw now in watts, and the energy used today. */
export function Demo() {
  return (
    <View class="gap-6">
      <SmartPlug name="Kettle" checked watts={1840} today={sample.plug_hours} />
      <SmartPlug name="Desk fan" watts={0} today={sample.plug_hours} variant="bars" />
    </View>
  );
}
