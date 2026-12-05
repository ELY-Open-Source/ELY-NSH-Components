import { signal, View } from "nsh";
import { Tabs } from "nsh/base";
import { Tab } from "ely-nsh";

export default function TabDemo() {
  const on = signal("Mix");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Tabs class="flex-row">
        {["Mix", "Edit", "Export"].map((t) => <Tab text={t} selected={on() === t} onPress={() => on.set(t)} />)}
      </Tabs>
    </View>
  );
}
