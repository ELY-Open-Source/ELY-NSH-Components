import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1002 DifferentiationGroups: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1002" } });
  await measure(app, "1002 DifferentiationGroups mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1002 DIFFERENTIATIONGROUPS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
