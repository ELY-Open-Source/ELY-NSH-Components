import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1088 TeamDetail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1088" } });
  await measure(app, "1088 TeamDetail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1088 TEAMDETAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
