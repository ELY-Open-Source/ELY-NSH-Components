import { signal, View } from "nsh";
import { TableOfContents } from "ely-nsh";

const items = ["Overview", "Routing", "Inputs", "Outputs", "Effects", "Export"].map((label, i) => ({
  href: `#${label.toLowerCase()}`,
  label,
  level: i === 2 || i === 3 ? 1 : 0,
}));

export default function TableOfContentsDemo() {
  const at = signal("#overview");
  return (
    <View class="w-full max-w-[280px]">
      <TableOfContents items={items} value={at()} onOpen={({ href }) => at.set(href)} />
    </View>
  );
}
