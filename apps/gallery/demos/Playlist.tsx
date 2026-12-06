import { View, signal } from "nsh";
import { Playlist } from "ely-nsh";

const tracks = [
  { title: "Night drive", value: "3:42" },
  { title: "Low tide", value: "4:05" },
  { title: "Static", value: "2:58" },
  { title: "Copper line", value: "5:11" },
  { title: "Afterglow", value: "3:27" },
];

export default function PlaylistDemo() {
  const current = signal<number | null>(0);
  return (
    <View class="w-full max-w-[480px] h-[360px] gap-9">
      <Playlist label="Night drive mixes" items={tracks} rowCount={tracks.length} current={current()}
        onPress={({ value }) => current.set(value)} />
    </View>
  );
}
