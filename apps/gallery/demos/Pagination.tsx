import { signal, View } from "nsh";
import { Label, Pagination } from "ely-nsh";

export default function PaginationDemo() {
  const page = signal(4);
  return (
    <View class="w-full max-w-[480px] gap-6">
      <Label text="Takes" />
      <Pagination page={page()} total={12} onChange={({ page: p }) => page.set(p)} />
    </View>
  );
}
