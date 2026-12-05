import { signal, View } from "nsh";
import { SearchBar } from "ely-nsh";

export default function SearchBarDemo() {
  const q = signal("");
  return (
    <View class="w-full max-w-[560px]">
      <SearchBar label="Session search" placeholder="Search sessions" value={q()} onChange={({ value }) => q.set(value)} />
    </View>
  );
}
