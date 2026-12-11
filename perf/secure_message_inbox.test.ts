import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0584 SecureMessageInbox: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0584" } });
  await measure(app, "0584 SecureMessageInbox mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0584 SECUREMESSAGEINBOX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
