import { View } from "nsh";
import { DialogueBox } from "ely/game";
import { sample } from "../samples/game";

/** 2089 DialogueBox: a character speaking: their portrait and name, the line typed out, the replies to choose from, and a key to skip ahead. */
export function Demo() {
  return (
    <View class="gap-6">
      <DialogueBox speaker={sample.speakers[0]} portrait={sample.portrait} line={sample.lines[0]} replies={sample.replies} />
      <DialogueBox speaker={sample.speakers[1]} portrait={sample.portrait} line={sample.lines[1]} replies={sample.replies} variant="ink" />
    </View>
  );
}
