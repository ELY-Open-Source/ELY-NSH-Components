import { platform, signal, Text, View } from "nsh";
import { MenuItem } from "nsh/base";
import { SplitButton } from "ely-nsh";

const FORMATS = ["PNG", "SVG", "PDF"];
// Touch devices get 44pt rows (A40).
const ROW = platform.desktop ? "h-9" : "h-11";

export default function SplitButtons() {
  const format = signal("PNG");
  return (
    <View class="flex-row flex-wrap items-center justify-center gap-4">
      {["default", "primary"].map((variant) => (
        <SplitButton label="Export" variant={variant as "default" | "primary"}>
          {FORMATS.map((name) => (
            <MenuItem
              checked={format() === name}
              role="menuitemradio"
              class={`${ROW} flex-row items-center px-4 hover:bg-muted`}
              onSelect={() => format.set(name)}
            >
              <Text class="font-mono text-[12px] text-foreground">{name}</Text>
            </MenuItem>
          ))}
        </SplitButton>
      ))}
    </View>
  );
}
