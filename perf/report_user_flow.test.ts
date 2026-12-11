import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1943 ReportUserFlow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1943" } });
  await measure(app, "1943 ReportUserFlow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1943 REPORTUSERFLOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
