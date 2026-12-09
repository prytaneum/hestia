setTimeout(() => {
  parent.postMessage({ type: 'looping' }, '*');
  while (true) {}
}, 200);
