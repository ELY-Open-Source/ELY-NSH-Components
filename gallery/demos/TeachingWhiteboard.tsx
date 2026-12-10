import { View } from "nsh";
import { TeachingWhiteboard } from "ely/education";
import { sample } from "../samples/education";

/** 0951 TeachingWhiteboard: the shared board: who is drawing on it, the board pages as dots, the canvas with its tools and a pinned prompt, and keys to add a page, save it or hand it out. */
export function Demo() {
  return (
    <View class="gap-6">
      <TeachingWhiteboard prompt={sample.board_prompt} editors={sample.board_editors} pages={3} />
      <TeachingWhiteboard prompt={sample.board_prompt} editors={sample.board_editors} pages={2} variant="ruled" />
    </View>
  );
}
