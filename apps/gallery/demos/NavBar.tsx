import { View } from "nsh";
import { NavBar } from "ely-nsh";

export default function NavBarDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <NavBar title="Night drive" back="Back" actions={[{ id: "share", label: "Share" }, { id: "export", label: "Export" }]} />
    </View>
  );
}
