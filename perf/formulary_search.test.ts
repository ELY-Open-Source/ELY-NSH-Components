import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0905 FormularySearch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0905" } });
  await measure(app, "0905 FormularySearch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0905 FORMULARYSEARCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
