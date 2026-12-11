import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1202 SpanDetail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1202" } });
  await measure(app, "1202 SpanDetail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1202 SPANDETAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
