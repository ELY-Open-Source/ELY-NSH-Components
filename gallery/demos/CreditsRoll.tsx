import { View } from "nsh";
import { CreditsRoll } from "ely/game";
import { sample } from "../samples/game";

/** 2104 CreditsRoll: the credits: the studio's mark, each department with its people, rolling up the screen, with a key to skip. */
export function Demo() {
  return (
    <View class="gap-6">
      <CreditsRoll studio={sample.studio} roles={sample.credit_roles} people={sample.credit_people} />
      <CreditsRoll studio={sample.studio} roles={sample.credit_roles} people={sample.credit_people} variant="cells" />
    </View>
  );
}
