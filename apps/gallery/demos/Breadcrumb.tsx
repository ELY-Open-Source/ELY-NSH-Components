import { View } from "nsh";
import { Breadcrumb } from "ely-nsh";

export default function BreadcrumbDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Breadcrumb items={["Sessions", "Night drive", "Takes"]} />
    </View>
  );
}
