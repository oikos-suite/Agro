// The amber mark of a pill of choices (.pill-nav): one element that slides under the current
// choice, so a change reads as one thing moving. Returns the function that moves it; with nothing
// to point at, the mark fades away.
function pillMark(pill) {
  const mark = document.createElement('span');
  mark.className = 'pill-mark';
  pill.append(mark);
  let current = null;

  function move(choice) {
    current = choice;
    mark.classList.toggle('on', Boolean(choice));
    if (!choice) return;
    mark.style.width = `${choice.offsetWidth}px`;
    mark.style.translate = `${choice.offsetLeft}px`;
  }
  // Widths change with the window, and once the web font arrives.
  new ResizeObserver(() => move(current)).observe(pill);
  document.fonts.addEventListener('loadingdone', () => move(current));
  return move;
}
