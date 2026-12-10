import { View } from "nsh";
import { SkipButtons } from "ely/media";

/** 1999 SkipButtons: jumping back or ahead: a back key and an ahead key, each naming its seconds, around the time in an LCD window. */
export function Demo() {
  return (
    <View class="gap-6">
      <SkipButtons at={754} length={2880} back={15} ahead={30} />
      <SkipButtons at={120} length={2880} back={10} ahead={45} variant="frame" size="large" />
    </View>
  );
}
