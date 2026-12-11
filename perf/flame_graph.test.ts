import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1213 FlameGraph: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1213" } });
  await measure(app, "1213 FlameGraph mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1213 FLAMEGRAPH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
