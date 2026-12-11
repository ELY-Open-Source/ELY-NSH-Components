import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0998 ParentMessage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0998" } });
  await measure(app, "0998 ParentMessage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0998 PARENTMESSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
