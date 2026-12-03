import init, { available_audio_assets, set_audio_asset } from './pkg/client.js';
    init().then(() => {
      for (const name of available_audio_assets().split(',').filter(Boolean)) {
        const request = new XMLHttpRequest();
        request.open('HEAD', `/assets/audio/${name}.ogg`);
        request.onload = () => {
          if (request.status >= 200 && request.status < 300) set_audio_asset(name);
        };
        request.onerror = () => {};
        request.send();
      }
    }).catch((error) => {
      const panel = document.getElementById('error');
      panel.textContent = `Không tải được client WebAssembly: ${error}`;
      panel.style.display = 'block';
    });
