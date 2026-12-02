if (navigator.clipboard?.writeText) {
  const status = document.querySelector('#copy-status');
  for (const block of document.querySelectorAll('.command')) {
    const code = block.querySelector('code');
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = 'Copy';
    const title = block.closest('section').querySelector('h2').textContent.trim();
    button.setAttribute('aria-label', `Copy commands: ${title}`);
    button.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(code.textContent);
        status.textContent = 'Commands copied.';
        button.textContent = 'Copied';
      } catch {
        status.textContent = 'Could not copy automatically. Select the commands to copy them.';
        button.textContent = 'Copy failed';
      }
    });
    block.prepend(button);
  }
}
