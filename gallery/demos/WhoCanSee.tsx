import { View } from "nsh";
import { WhoCanSee } from "ely/social";
import { sample } from "../samples/social";

/** 1939 WhoCanSee: who may see something: public, friends, close friends, only you or chosen people, and the chosen people as tags when it is them. */
export function Demo() {
  return (
    <View class="gap-6">
      <WhoCanSee value={1} people={[]} />
      <WhoCanSee value={4} people={sample.people} variant="card" />
    </View>
  );
}
