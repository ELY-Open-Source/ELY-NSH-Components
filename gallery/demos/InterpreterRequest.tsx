import { View } from "nsh";
import { InterpreterRequest } from "ely/medical";
import { sample } from "../samples/medical";

/** 0853 InterpreterRequest: asking for an interpreter for a visit: the language found by typing, in person, by video or by phone, and a request key once a language is picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <InterpreterRequest languages={sample.languages} />
      <InterpreterRequest languages={sample.languages} variant="solid" />
    </View>
  );
}
