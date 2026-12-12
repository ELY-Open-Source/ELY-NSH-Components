import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0584 SecureMessageInbox: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0584" } });
  await measure(app, "0584 SecureMessageInbox theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
