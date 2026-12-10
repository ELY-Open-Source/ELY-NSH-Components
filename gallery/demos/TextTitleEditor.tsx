import { View } from "nsh";
import { TextTitleEditor } from "ely/video";
import { sample } from "../samples/video";

/** 1417 TextTitleEditor: a title's text and type: the words, the font and size, and the alignment. */
export function Demo() {
  return (
    <View class="gap-6">
      <TextTitleEditor text="The Long Shore" fonts={sample.fonts} points={96} />
      <TextTitleEditor text="Chapter Two" fonts={sample.fonts} points={48} variant="solid" />
    </View>
  );
}
