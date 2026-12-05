import { signal, View } from "nsh";
import { EmptyState } from "ely-nsh";

export default function EmptyStateDemo() {
  const takes = signal(0);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <EmptyState title="No takes yet" action="Record take" onAction={() => takes.set(takes() + 1)} />
    </View>
  );
}
