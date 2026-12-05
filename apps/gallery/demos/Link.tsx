import { View } from "nsh";
import { Link } from "ely-nsh";

export default function LinkDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Link text="Open session log" href="https://example.com/session" />
    </View>
  );
}
