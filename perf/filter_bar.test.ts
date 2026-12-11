import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0132 FilterBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0132" } });
  await measure(app, "0132 FilterBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0132 FILTERBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
