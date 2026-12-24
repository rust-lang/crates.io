/**
 * Attachment that sets `--play-state` to `paused` while the element is outside of the viewport. Browsers keep updating
 * CSS animations that nobody can see, which costs several percent of a CPU core.
 */
export function pauseOffscreen(element: HTMLElement) {
  let observer = new IntersectionObserver(entries => {
    let isVisible = entries.at(-1)!.isIntersecting;
    element.style.setProperty('--play-state', isVisible ? 'running' : 'paused');
  });
  observer.observe(element);
  return () => observer.disconnect();
}
