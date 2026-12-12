import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1749 DeparturesBoard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1749" } });
  await measure(app, "1749 DeparturesBoard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
