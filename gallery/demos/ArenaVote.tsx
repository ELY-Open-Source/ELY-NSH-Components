import { View } from "nsh";
import { ArenaVote } from "ely/ai";
import { sample } from "../samples/ai";

/** 2601 ArenaVote: a blind vote between two models: the prompt, two unnamed answers, keys to vote, and after the vote the models named. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArenaVote prompt={sample.pp_prompt} answers={sample.pp_answers} models={sample.pg_models} />
      <ArenaVote prompt={sample.pp_prompt} answers={sample.pp_answers} models={sample.pg_models} variant="primary" />
    </View>
  );
}
