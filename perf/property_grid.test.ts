import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0149 PropertyGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0149" } });
  await measure(app, "0149 PropertyGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0149 PROPERTYGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
