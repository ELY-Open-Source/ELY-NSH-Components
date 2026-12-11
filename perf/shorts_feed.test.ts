import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1986 ShortsFeed: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1986" } });
  await measure(app, "1986 ShortsFeed mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1986 SHORTSFEED");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
