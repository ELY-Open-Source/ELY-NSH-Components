import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1852 ReplyQuote: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1852" } });
  await measure(app, "1852 ReplyQuote mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1852 REPLYQUOTE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
