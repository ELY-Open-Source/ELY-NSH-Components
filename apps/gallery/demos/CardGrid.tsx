import { View } from "nsh";
import { CardGrid } from "ely-nsh";

const items = ["Dusty drums", "Tape bass", "Glass keys", "Night leads", "Field noise", "Analog hats"]
  .map((title, i) => ({ title, value: String(24 + i * 8).padStart(3, "0"), body: "" }));

export default function CardGridDemo() {
  return (
    <View class="w-full max-w-[960px]">
      <CardGrid label="Sample packs" items={items} />
    </View>
  );
}
