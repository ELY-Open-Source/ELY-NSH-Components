import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1749 DeparturesBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1749" } });
  await measure(app, "1749 DeparturesBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1749 DEPARTURESBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
