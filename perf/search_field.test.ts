import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0016 SearchField: filters and clears", async () => {
  const app = await open("../App.tsx", { storage: { page: "0016" } });
  await app.press("0016 SEARCHFIELD");
  await measure(app, "0016 SearchField filter", async () => {
    for (let i = 0; i < 4; i++) {
      await app.type("label:SEARCH COMMANDS >> nth=0", "res");
      await app.press("label:CLEAR SEARCH");
      await app.type("label:SEARCH COMMANDS >> nth=0", "zz");
      await app.keyboard.press("escape");
      await app.wait(100);
    }
  });
}, 60_000);
