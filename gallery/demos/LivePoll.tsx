import { View } from "nsh";
import { LivePoll } from "ely/education";
import { sample } from "../samples/education";

/** 0953 LivePoll: a question put to the class: the choices to vote on, a vote key, then the running tally as bars with the turnout; the vote can be changed until the poll closes. */
export function Demo() {
  return (
    <View class="gap-6">
      <LivePoll question={sample.poll_question} options={sample.poll_options} votes={sample.poll_votes} />
      <LivePoll question={sample.poll_question} options={sample.poll_options} votes={sample.poll_votes} done={true} variant="card" />
    </View>
  );
}
