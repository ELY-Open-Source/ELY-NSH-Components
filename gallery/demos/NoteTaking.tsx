import { View } from "nsh";
import { NoteTaking } from "ely/education";
import { sample } from "../samples/education";

/** 0939 NoteTaking: a learner's notes on a lesson: a Markdown editor with edit and preview, tags that file the note, the lesson it hangs on, and a key that saves it. */
export function Demo() {
  return (
    <View class="gap-6">
      <NoteTaking lesson={sample.lessons[2]} value={sample.note} tags={sample.note_tags} />
      <NoteTaking lesson={sample.lessons[2]} value={sample.note} tags={sample.note_tags} variant="tabs" />
    </View>
  );
}
