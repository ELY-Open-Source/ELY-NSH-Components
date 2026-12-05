import { signal, View } from "nsh";
import { TagInput } from "ely-nsh";

export default function TagInputs() {
  const tags = signal(["Techno", "Ambient", "Dub"]);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <TagInput label="Genres" placeholder="Add genre" value={tags()} onChange={({ value }) => tags.set(value)} />
    </View>
  );
}
