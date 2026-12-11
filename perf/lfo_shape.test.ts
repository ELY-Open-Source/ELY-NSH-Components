import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0347 LfoShape: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0347" } });
  await measure(app, "0347 LfoShape mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0347 LFOSHAPE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
