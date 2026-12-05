import { View } from "nsh";
import { AvatarGroup } from "ely-nsh";

export default function AvatarGroupDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <AvatarGroup label="Session collaborators" names={["Mara Linden", "Tomas Reyes", "Ines Okafor", "Jonas Weber", "Priya Nair", "Sam Hale"]} />
    </View>
  );
}
