import { signal, View } from "nsh";
import { Rating } from "ely-nsh";

export default function RatingDemo() {
  const v = signal<number>(3);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Rating label="Rating" value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
