import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0857 ProblemList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0857" } });
  await measure(app, "0857 ProblemList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0857 PROBLEMLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
