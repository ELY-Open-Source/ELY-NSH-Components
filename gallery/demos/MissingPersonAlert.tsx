import { View } from "nsh";
import { MissingPersonAlert } from "ely/gov";
import { sample } from "../samples/gov";

/** 2500 MissingPersonAlert: a missing person alert: the urgent notice, the person's photo and description, where they were last seen, and keys to call or share. */
export function Demo() {
  return (
    <View class="gap-6">
      <MissingPersonAlert name="Li Ming" photo="asset:/gallery/assets/take1.png" facts={sample.missing_facts} notice={sample.missing_notice} />
      <MissingPersonAlert name="Li Ming" photo="asset:/gallery/assets/take1.png" facts={sample.missing_facts} notice={sample.missing_notice} variant="plate" />
    </View>
  );
}
