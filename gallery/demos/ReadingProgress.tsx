import { View } from "nsh";
import { ReadingProgress } from "ely/media";

/** 1968 ReadingProgress: how far through a story the reader is: a bar along the top with the share read and the minutes left. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReadingProgress read={0.35} minutes={9} />
      <ReadingProgress read={0.8} minutes={12} variant="cells" size="large" />
    </View>
  );
}
