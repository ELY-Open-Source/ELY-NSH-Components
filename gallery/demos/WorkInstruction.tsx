import { View } from "nsh";
import { WorkInstruction } from "ely/industry";
import { sample } from "../samples/industry";

/** 2230 WorkInstruction: work instructions at the station: the steps with the current one, the picture for this step, and a key to confirm it and go on. */
export function Demo() {
  return (
    <View class="gap-6">
      <WorkInstruction steps={sample.wi_steps} details={sample.wi_details} pictures={sample.wi_pictures} />
      <WorkInstruction steps={sample.wi_steps} details={sample.wi_details} pictures={sample.wi_pictures} variant="row" />
    </View>
  );
}
