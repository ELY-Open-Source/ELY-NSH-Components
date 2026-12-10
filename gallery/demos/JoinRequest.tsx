import { View } from "nsh";
import { JoinRequest } from "ely/social";
import { sample } from "../samples/social";

/** 1912 JoinRequest: one request to join a group: the person and how long they have had an account, their answers to the entry questions, and approve and decline keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <JoinRequest name={sample.people[3]} since="3 years" questions={sample.join_questions} answers={sample.join_answers} />
      <JoinRequest name={sample.people[2]} since="2 weeks" questions={sample.join_questions} answers={sample.join_answers} variant="cells" />
    </View>
  );
}
