import { mount, signal, Text, View } from "nsh";
import { Button, DomainCopy } from "ely/ui";
import { AlgoOrderPanel } from "ely/finance";

function App() {
  const status = signal("ready");
  const apply = async () => {
    const domains = await DomainCopy.domains();
    const defaults = await DomainCopy.get("finance");
    await DomainCopy.set("finance", { AO_TITLE: "算法委托", AO_QTY: "共 {qty} 股" });
    status.set(`ok:${domains.includes("finance")}:${defaults.AO_TITLE}`);
  };
  const reject = async () => {
    try {
      await DomainCopy.set("finance", { NO_SUCH_KEY: "X" });
      status.set("unexpected-ok");
      return;
    } catch {}
    try {
      await DomainCopy.set("finance", { AO_QTY: "股" });
      status.set("unexpected-placeholder-ok");
      return;
    } catch {
      status.set("rejected");
    }
  };
  const reset = async () => {
    await DomainCopy.reset("finance");
    status.set("reset");
  };
  return (
    <View class="gap-4 p-4">
      <Text>{status()}</Text>
      <Button label="APPLY COPY" onPress={apply} />
      <Button label="BAD COPY" onPress={reject} />
      <Button label="RESET COPY" onPress={reset} />
      <AlgoOrderPanel qty={500} />
    </View>
  );
}

mount(App);
