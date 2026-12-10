import { View } from "nsh";
import { ExitTicket } from "ely/education";
import { sample } from "../samples/education";

/** 0968 ExitTicket: a check at the end of a lesson: how well the learner understood on a scale, one thing they learned, one question they still have, and a key that hands it in. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExitTicket lesson={sample.lessons[3]} />
      <ExitTicket lesson={sample.lessons[4]} variant="bare" />
    </View>
  );
}
