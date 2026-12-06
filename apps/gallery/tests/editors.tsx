import { mount, signal, Storage, Text, View } from "nsh";
import { CodeEditor, ColorPicker, CurveEditor, EmojiPicker, MarkdownEditor, MentionInput, RichTextEditor } from "ely-nsh";

// Test-only probes: each editor writes what it reports as `got=<value>`; storage `only` picks the case.
const only = await Storage.getItem("only");

function Fixture() {
  const got = signal("none");
  const text = signal("ping ");
  const md = signal("**Loud**");
  const color = signal("#3b82f6");
  const curve = signal([{ x: 0, y: 0 }, { x: 0.5, y: 0.5 }, { x: 1, y: 1 }]);
  const say = (what: string) => ({ value }: { value: unknown }) => got.set(`${what}:${typeof value === "string" ? value : JSON.stringify(value)}`);
  return (
    <View class="w-[560px] h-[800px] gap-2 p-6">
      {only === "CodeEditor" && <CodeEditor label="Probe code" value={text()} language="rust" onChange={({ value }) => { text.set(value); got.set(`code:${value}`); }} />}
      {only === "MarkdownEditor" && <MarkdownEditor label="Probe md" value={md()} onChange={({ value }) => md.set(value)} />}
      {only === "RichTextEditor" && <RichTextEditor label="Probe rich" value={md()} onChange={({ value }) => { md.set(value); got.set(`rich:${value}`); }} />}
      {only === "MentionInput" && <MentionInput label="Probe mention" value={text()} options={["Mara", "Marek", "Omar", "Lena"]}
        onChange={({ value }) => text.set(value)} onMention={say("mention")} />}
      {only === "EmojiPicker" && <EmojiPicker label="Probe emoji" value="" onChange={say("emoji")} />}
      {only === "ColorPicker" && <ColorPicker label="Probe color" value={color()} onChange={({ value }) => { color.set(value); got.set(`color:${value}`); }} />}
      {only === "CurveEditor" && <CurveEditor label="Probe curve" value={curve()} onChange={({ value }) => { curve.set(value); got.set(`curve:${value.map((p: { y: number }) => p.y.toFixed(2)).join(",")}`); }} />}
      <Text>{`got=${got()}`}</Text>
      <Text>{`text=${text()}`}</Text>
      <Text>{`md=${md()}`}</Text>
    </View>
  );
}

mount(Fixture);
