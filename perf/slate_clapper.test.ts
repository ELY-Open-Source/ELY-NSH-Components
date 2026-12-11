import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1461 SlateClapper: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1461" } });
  await measure(app, "1461 SlateClapper mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1461 SLATECLAPPER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
