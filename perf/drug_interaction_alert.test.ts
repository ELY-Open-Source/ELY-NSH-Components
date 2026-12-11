import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0900 DrugInteractionAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0900" } });
  await measure(app, "0900 DrugInteractionAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0900 DRUGINTERACTIONALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
