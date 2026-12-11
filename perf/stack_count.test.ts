import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2114 StackCount: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2114" } });
  await measure(app, "2114 StackCount mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2114 STACKCOUNT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
