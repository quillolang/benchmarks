//! The page's head: the same viewport and the same CSS as Quillo Calc's page
//! (quillo: mobile/examples/calculator/main.qwe, `PAGE_CSS` and the component's `style`).

pub const HEAD: &str = r#"<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover"/>
<title>Dioxus Calc</title>
<style>
html, body { height: 100%; margin: 0; background: #000; overscroll-behavior: none }
body { display: flex; justify-content: center; font-family: -apple-system, system-ui, "Helvetica Neue", sans-serif;
       -webkit-user-select: none; user-select: none; -webkit-touch-callout: none }
#main { display: contents }
.calc { box-sizing: border-box; width: 100%; max-width: 430px; height: 100%; display: flex; flex-direction: column;
        justify-content: flex-end; outline: none; color: #fff; position: relative;
        padding: env(safe-area-inset-top) 16px calc(env(safe-area-inset-bottom) + 20px) }
.sum { min-height: 28px; text-align: right; padding: 0 12px; font-size: 22px; color: #8e8e93;
       font-variant-numeric: tabular-nums }
.screen { text-align: right; padding: 0 12px 14px; font-weight: 300; line-height: 1.1; white-space: nowrap;
          font-variant-numeric: tabular-nums; font-size: 88px }
.screen.m { font-size: 68px }
.screen.s { font-size: 52px }
.screen.xs { font-size: 42px }
.clip { display: flex; justify-content: flex-end; align-items: center; gap: 8px; min-height: 40px; padding: 0 8px 4px }
.chip { border: 0; border-radius: 20px; background: #2c2c2e; color: #fff; font: inherit; font-size: 16px;
        padding: 9px 16px; touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.chip:active { background: #636366 }
.said { font-size: 16px; color: #b39dff; padding: 9px 8px }
.keys { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 18px 12px; padding-bottom: 6px }
.key { aspect-ratio: 1; border: 0; border-radius: 50%; font: inherit; font-size: 34px; color: #fff;
       background-color: #2c2c2e; touch-action: manipulation; -webkit-tap-highlight-color: transparent;
       background-image: linear-gradient(180deg, rgba(255, 255, 255, .22), rgba(255, 255, 255, 0) 48%, rgba(0, 0, 0, .28));
       --glow: 255, 255, 255; --edge: #101012;
       --solid: inset 0 2px 1px rgba(255, 255, 255, .3), inset 0 -5px 6px rgba(0, 0, 0, .38), 0 6px 0 var(--edge);
       box-shadow: var(--solid); text-shadow: 0 -1px 1px rgba(0, 0, 0, .35); width: 100%; min-width: 0; margin: 0; padding: 0;
       transition: background-color .25s, color .25s, transform .08s, box-shadow .08s }
.key:active { transform: translateY(5px);
              box-shadow: inset 0 2px 1px rgba(255, 255, 255, .2), inset 0 -3px 5px rgba(0, 0, 0, .45), 0 1px 0 var(--edge) }
.key.fn { background-color: #5a5a5f; font-size: 30px; --edge: #2b2b2f }
.key.op { background-color: #7c4dff; font-size: 40px; --glow: 150, 110, 255; --edge: #4420a8 }
.key.glow-a { animation: calc-glow-a 1.1s ease-out }
.key.glow-b { animation: calc-glow-b 1.1s ease-out }
@keyframes calc-glow-a {
    from { transform: translateY(5px); box-shadow: var(--solid), 0 0 26px 6px rgba(var(--glow), .85); filter: brightness(1.9) }
    18% { transform: translateY(0) }
    to { transform: translateY(0); box-shadow: var(--solid), 0 0 0 0 rgba(var(--glow), 0); filter: brightness(1) }
}
@keyframes calc-glow-b {
    from { transform: translateY(5px); box-shadow: var(--solid), 0 0 26px 6px rgba(var(--glow), .85); filter: brightness(1.9) }
    18% { transform: translateY(0) }
    to { transform: translateY(0); box-shadow: var(--solid), 0 0 0 0 rgba(var(--glow), 0); filter: brightness(1) }
}
@media (prefers-reduced-motion: reduce) { .key.glow-a, .key.glow-b { animation-duration: .2s } }
.key.op.on { background-color: #fff; color: #7c4dff; text-shadow: none; --edge: #b9b9c4 }
.bar { flex: 1; display: flex; align-items: flex-start; padding: 10px 4px 0 }
.title { flex: 1; min-width: 0; padding: 8px 4px; text-align: center; font-size: 17px; font-weight: 600;
         white-space: nowrap; overflow: hidden; text-overflow: ellipsis }
.title.unnamed { color: #8e8e93; font-weight: 400 }
.link { border: 0; background: none; font: inherit; font-size: 17px; color: #b39dff; padding: 8px;
        touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.link:active { opacity: .5 }
.link:disabled { color: #48484a }
.past { position: absolute; inset: 0; z-index: 1; box-sizing: border-box; display: flex; flex-direction: column;
        background: #1c1c1e; padding: env(safe-area-inset-top) 12px env(safe-area-inset-bottom) }
.past header { display: flex; align-items: center; justify-content: space-between; padding: 10px 4px 6px }
.past h2 { margin: 0; font-size: 17px; font-weight: 600 }
.past ol { flex: 1; overflow-y: auto; -webkit-overflow-scrolling: touch; list-style: none; margin: 0; padding: 0 }
.past li { border-bottom: 1px solid #2c2c2e }
.slide { display: flex; overflow-x: auto; overflow-y: hidden; scroll-snap-type: x mandatory; scrollbar-width: none;
         overscroll-behavior-x: contain; -webkit-overflow-scrolling: touch }
.slide::-webkit-scrollbar { display: none }
.row { flex: none; width: 100%; display: flex; flex-wrap: wrap; align-items: center; scroll-snap-align: start }
.tags { flex-basis: 100%; display: flex; flex-wrap: wrap; align-items: center; gap: 6px; padding: 0 8px 10px 12px; color: #636366 }
.tag { display: inline-flex; align-items: center; border-radius: 14px; background: #2c2c2e; color: #d1c4ff; font-size: 14px }
.tag.on { background: #7c4dff; color: #fff }
.tagname { border: 0; background: none; font: inherit; color: inherit; padding: 5px 4px 5px 10px;
           touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.tagoff { border: 0; background: none; color: #8e8e93; padding: 7px 9px 7px 4px;
          touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.tagin { flex: 1; min-width: 70px; max-width: 150px; border: 0; background: none; outline: none; font: inherit; font-size: 16px;
         color: #d1c4ff; padding: 4px 2px; -webkit-user-select: text; user-select: text }
.tagin::placeholder { color: #48484a }
.strip { display: flex; gap: 6px; overflow-x: auto; scrollbar-width: none; padding: 2px 4px 10px; flex: none }
.strip::-webkit-scrollbar { display: none }
.pick { flex: none; border: 0; border-radius: 16px; background: #2c2c2e; color: #d1c4ff; font: inherit; font-size: 15px;
        padding: 6px 14px; touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.pick.on { background: #7c4dff; color: #fff }
.del { flex: none; width: 84px; border: 0; background: #ff453a; color: #fff; scroll-snap-align: end;
       touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.del:active { background: #c9342c }
.lock { flex: none; width: 44px; height: 44px; border: 0; border-radius: 50%; background: none; padding: 0;
        color: #636366; touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.lock.on { color: #b39dff; background: #2c2c2e }
.name { flex: 1; min-width: 0; border: 0; background: none; outline: none; font: inherit; font-size: 17px;
        color: #b39dff; padding: 10px 6px; -webkit-user-select: text; user-select: text }
.name::placeholder { color: #48484a }
.lens { flex: none; width: 40px; height: 44px; border: 0; background: none; padding: 0; color: #8e8e93;
        touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.lens:active { color: #fff }
.lens.on { color: #b39dff }
.tools { margin-left: auto; display: flex }
.item { display: flex; align-items: center; padding: 2px 0 }
.item b { flex: none; font-size: 22px; font-weight: 300; padding: 0 4px 0 8px; font-variant-numeric: tabular-nums }
.amount { flex: none; width: 110px; border: 0; border-bottom: 1px solid #48484a; border-radius: 0; background: none; outline: none;
          font: inherit; font-size: 20px; color: #fff; text-align: right; padding: 8px 4px;
          -webkit-user-select: text; user-select: text }
.amount::placeholder { color: #48484a }
.adder { display: flex; align-items: center; gap: 6px; padding: 8px 0 4px 8px; border-top: 1px solid #2c2c2e }
.total { display: flex; align-items: baseline; justify-content: space-between; width: 100%; border: 0; background: none;
         font: inherit; color: #fff; padding: 12px; border-top: 1px solid #48484a;
         touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.total span { font-size: 17px; color: #8e8e93 }
.total b { font-size: 34px; font-weight: 300; font-variant-numeric: tabular-nums }
.total:active { background: #2c2c2e }
.make { margin: auto; text-align: center; color: #8e8e93; font-size: 17px; padding: 0 24px }
.foot { display: flex; justify-content: center; padding: 4px 0 }
.sumrow.version { max-width: none; width: 100% }
.sumrow span.when { font-size: 14px; color: #b39dff }
.sumrow span.now { display: inline; font-size: 13px; color: #8e8e93; text-transform: uppercase; letter-spacing: .06em }
.sumrow { display: block; flex: none; max-width: 55%; border: 0; background: none; font: inherit; color: #fff; text-align: right;
          padding: 12px 12px; touch-action: manipulation; -webkit-tap-highlight-color: transparent;
          font-variant-numeric: tabular-nums }
.sumrow:active { background: #2c2c2e }
.sumrow span { display: block; font-size: 17px; color: #8e8e93; overflow-wrap: anywhere }
.sumrow b { display: block; font-size: 30px; font-weight: 300 }
.lens.due, .remind.due .set { color: #ff9f0a }
.remind { flex-basis: 100%; display: flex; flex-wrap: wrap; align-items: center; gap: 4px; padding: 0 8px 10px 12px }
.set { display: inline-flex; align-items: center; gap: 6px; border: 0; border-radius: 14px; background: #2c2c2e; color: #d1c4ff;
       font: inherit; font-size: 14px; padding: 5px 12px 5px 8px; touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.whenin { flex: 1; min-width: 190px; border: 0; border-radius: 10px; background: #2c2c2e; color: #fff; color-scheme: dark; outline: none;
          font: inherit; font-size: 16px; padding: 8px 10px; -webkit-user-select: text; user-select: text }
.whenin.every { flex: none; min-width: 0; -webkit-appearance: none; appearance: none }
.until { display: inline-flex; align-items: center; gap: 6px; flex: 1; color: #8e8e93; font-size: 15px }
.until .whenin { min-width: 130px }
.set { text-align: left }
.remind .said { flex-basis: 100%; padding: 2px 4px; font-size: 14px }
.count { display: inline-block; min-width: 18px; margin-left: 6px; border-radius: 9px; background: #ff9f0a; color: #000;
         font-size: 13px; font-weight: 600; line-height: 18px; text-align: center; padding: 0 5px; box-sizing: border-box }
.ask { display: flex; align-items: center; gap: 4px; margin: 4px 0 8px; padding: 6px 6px 6px 14px; border-radius: 14px;
       background: #2c2c2e }
.ask p { flex: 1; margin: 0; font-size: 16px }
.link.strong { font-weight: 600 }
.ask p { overflow-wrap: anywhere }
.link.danger { color: #ff6b6b; font-weight: 600 }
.none { margin: auto; color: #8e8e93; font-size: 17px }
.calnav { flex: none; display: flex; align-items: center; gap: 2px; padding: 0 0 6px }
.calnav h3 { flex: 1; min-width: 0; margin: 0; font-size: 17px; font-weight: 600; text-align: center; white-space: nowrap;
             overflow: hidden; text-overflow: ellipsis }
.calnav .step { font-size: 28px; line-height: 1; padding: 2px 14px 6px }
.month { flex: 1; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); align-content: start; gap: 2px;
         overflow-y: auto; -webkit-overflow-scrolling: touch }
.dow { text-align: center; font-size: 12px; color: #8e8e93; padding: 4px 0 }
.cell { display: flex; flex-direction: column; align-items: center; gap: 2px; min-width: 0; min-height: 56px; border: 0;
        border-radius: 10px; background: none; font: inherit; color: #fff; padding: 6px 0 4px; margin: 0;
        touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.cell:active { background: #2c2c2e }
.cell.out { color: #48484a }
.cell .num { width: 30px; font-size: 17px; line-height: 30px; border-radius: 50%; text-align: center }
.cell.today .num { background: #7c4dff; color: #fff; font-weight: 600 }
.cell .amt { max-width: 100%; font-size: 11px; color: #d1c4ff; white-space: nowrap; overflow: hidden;
             font-variant-numeric: tabular-nums }
.cell.out .amt { color: #636366 }
.dayrow { display: flex; align-items: baseline; gap: 10px; width: 100%; border: 0; background: none; font: inherit; color: #fff;
          text-align: left; padding: 14px 8px; touch-action: manipulation; -webkit-tap-highlight-color: transparent }
.dayrow:active { background: #2c2c2e }
.dayrow .dname { flex: none; width: 82px; font-size: 17px; white-space: nowrap }
.dayrow.today .dname { color: #b39dff; font-weight: 600 }
.dayrow .dcount { flex: 1; min-width: 0; font-size: 15px; color: #8e8e93; white-space: nowrap; overflow: hidden; text-overflow: ellipsis }
.dayrow .dcount.due { color: #ff9f0a }
.dayrow b { flex: none; font-size: 22px; font-weight: 300; font-variant-numeric: tabular-nums }
.cell { position: relative }
.cell .dot { position: absolute; top: 5px; right: 18%; width: 6px; height: 6px; border-radius: 50%; background: #ff9f0a }
.memo { flex: none; box-sizing: border-box; width: calc(100% - 8px); margin: 6px 4px 8px; border: 0; border-radius: 12px;
        background: #2c2c2e; color: #fff; font: inherit; font-size: 16px; line-height: 1.35; padding: 10px 12px; resize: none;
        outline: none; -webkit-user-select: text; user-select: text }
.memo::placeholder { color: #636366 }
.caltotal { flex: none; display: flex; align-items: baseline; justify-content: space-between; gap: 10px; padding: 12px;
            border-top: 1px solid #48484a }
.caltotal span { flex: none; font-size: 17px; color: #8e8e93 }
.caltotal b { min-width: 0; font-size: 30px; font-weight: 300; text-align: right; overflow-wrap: anywhere;
              font-variant-numeric: tabular-nums }
</style>"#;
