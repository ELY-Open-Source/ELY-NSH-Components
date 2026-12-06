import { signal, View } from "nsh";
import { Button, Overlay, Spinner, Text as Body } from "ely-nsh";

export default function OverlayDemo() {
  const open = signal(false);
  const render = () => {
    open.set(true);
    setTimeout(() => open.set(false), 2000);
  };
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Button label="Render mix" onPress={render} />
      <Overlay open={open()} title="Rendering" onClose={() => open.set(false)}>
        <Spinner label="Rendering" />
        <Body text="Rendering" />
      </Overlay>
    </View>
  );
}
