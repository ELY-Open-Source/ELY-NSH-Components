import { View } from "nsh";
import { GeofenceTrigger } from "ely/home";
import { sample } from "../samples/home";

/** 1583 GeofenceTrigger: run when people arrive or leave: arrive or leave, how far from home counts, and whose phones. */
export function Demo() {
  return (
    <View class="gap-6">
      <GeofenceTrigger radius={300} people={sample.members} chosen={sample.members_chosen} />
      <GeofenceTrigger radius={1000} people={sample.members} chosen={sample.members_chosen} variant="steps" />
    </View>
  );
}
