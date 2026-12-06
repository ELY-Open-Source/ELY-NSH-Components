import { signal } from "nsh";
import { EmojiPicker } from "ely-nsh";

export default function EmojiPickerDemo() {
  const pick = signal("");
  return <EmojiPicker label="Take reaction" value={pick()} onChange={({ value }) => pick.set(value)} />;
}
