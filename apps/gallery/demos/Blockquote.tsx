import { View } from "nsh";
import { Blockquote } from "ely-nsh";

export default function BlockquoteDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Blockquote text="Keep the low end mono below 120 Hz and the mix will hold up on every speaker." />
    </View>
  );
}
