import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2299 GridSingleLine: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2299" } });
  await measure(app, "2299 GridSingleLine mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2299 GRIDSINGLELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
