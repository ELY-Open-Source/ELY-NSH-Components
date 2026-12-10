import { View } from "nsh";
import { PollPost } from "ely/social";
import { sample } from "../samples/social";

/** 1865 PollPost: a poll: the question, the choices until a vote is cast, then each choice's share on a bar, the vote count and when it closes. */
export function Demo() {
  return (
    <View class="gap-6">
      <PollPost question={sample.poll_question} options={sample.poll_options} votes={[42, 17, 30]} ends={sample.poll_ends} />
      <PollPost question={sample.poll_question} options={sample.poll_options} votes={[8, 21, 5]} ends={sample.poll_ends} variant="cells" />
    </View>
  );
}
