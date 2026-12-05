import { signal, View } from "nsh";
import { NavItem } from "ely-nsh";

export default function NavItemDemo() {
  const at = signal("tracks");
  return (
    <View class="w-full max-w-[320px] gap-1">
      {[["Tracks", "tracks"], ["Mixer", "mixer"], ["Library", "library"]].map(([t, h]) => (
        <NavItem text={t} href={h} current={at() === h} onOpen={({ href }) => at.set(href)} />
      ))}
    </View>
  );
}
