import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2558 FileDiffApproval: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2558" } });
  await measure(app, "2558 FileDiffApproval mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2558 FILEDIFFAPPROVAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
