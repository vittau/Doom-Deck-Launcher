/* Website motion (spec 127). Everything here is decoration: without this file, or with
   reduced motion, every word, screenshot and link is still on the page. */
(function () {
  var still = matchMedia('(prefers-reduced-motion: reduce)');

  /* The Deck follows the tour: each step lends its screenshot to the Deck's screen. */
  var deck = document.querySelector('.deck');
  var screen = document.querySelector('.deck-screen');
  var steps = Array.prototype.slice.call(document.querySelectorAll('.tour-step'));
  var wide = matchMedia('(min-width: 1151px)');
  function live() { return wide.matches && !still.matches; }
  var shots = steps.map(function (step) {
    return { step: step, home: step.querySelector('.tour-shot'), link: step.querySelector('.tour-shot a') };
  });
  function show(index) {
    Array.prototype.forEach.call(screen.children, function (link) { link.classList.remove('on'); });
    var shot = shots[index];
    (shot && shot.link ? shot.link : screen.firstElementChild).classList.add('on');
    deck.setAttribute('data-cue', shot ? shot.step.getAttribute('data-cue') : '');
    steps.forEach(function (step, i) { step.classList.toggle('on', i === index); });
  }
  function place() {
    shots.forEach(function (shot) {
      if (shot.link) (live() ? screen : shot.home).appendChild(shot.link);
    });
    document.documentElement.classList.toggle('live', live());
    show(-1);
  }
  place();
  wide.addEventListener('change', place);
  still.addEventListener('change', place);
  /* The last step whose top passed the middle of the window, so jumps land right too. */
  var seen = new IntersectionObserver(function () {
    if (!live()) return;
    var index = -1;
    steps.forEach(function (step, i) {
      if (step.getBoundingClientRect().top <= innerHeight / 2) index = i;
    });
    show(index);
  }, { rootMargin: '-50% 0px -50% 0px' });
  steps.forEach(function (step) { seen.observe(step); });

  /* Embers rise from the braziers: a few sparks, only while the scene is on screen. */
  Array.prototype.forEach.call(document.querySelectorAll('canvas.embers'), function (canvas) {
    var pen = canvas.getContext('2d'), sparks = [], running = false, last = 0, w, h;
    function size() {
      var ratio = Math.min(devicePixelRatio || 1, 1.5);
      w = canvas.clientWidth; h = canvas.clientHeight;
      canvas.width = w * ratio; canvas.height = h * ratio;
      pen.setTransform(ratio, 0, 0, ratio, 0, 0);
    }
    function spark(anywhere) {
      var side = Math.random() < 0.5 ? 0.3 : 0.7;
      return { x: w * (side + (Math.random() - 0.5) * 0.36), y: anywhere ? h * Math.random() : h + 8,
        r: 0.8 + Math.random() * 1.7, rise: 14 + Math.random() * 30, sway: 6 + Math.random() * 16,
        phase: Math.random() * 6.3, life: 0.35 + Math.random() * 0.65 };
    }
    function frame(now) {
      if (!running) return;
      if (still.matches) { running = false; pen.clearRect(0, 0, w, h); return; }
      requestAnimationFrame(frame);
      if (now - last < 30) return;
      var dt = Math.min((now - last) / 1000, 0.1); last = now;
      pen.clearRect(0, 0, w, h);
      sparks.forEach(function (s, i) {
        s.y -= s.rise * dt;
        var fade = Math.max(0, Math.min(1, s.y / h * 1.5)) * s.life;
        if (s.y < 0) { sparks[i] = spark(false); return; }
        var x = s.x + Math.sin(now / 1400 + s.phase) * s.sway;
        pen.globalAlpha = fade * (0.7 + 0.3 * Math.sin(now / 130 + s.phase * 7));
        pen.fillStyle = s.r > 1.8 ? '#ffd078' : '#f08a3c';
        pen.beginPath();
        pen.moveTo(x, s.y - s.r * 2); pen.lineTo(x + s.r, s.y); pen.lineTo(x, s.y + s.r * 2); pen.lineTo(x - s.r, s.y);
        pen.fill();
      });
    }
    size();
    for (var i = 0; i < (w < 700 ? 18 : 38); i++) sparks.push(spark(true));
    addEventListener('resize', size);
    new IntersectionObserver(function (entries) {
      var on = entries[entries.length - 1].isIntersecting;
      if (on && !running && !still.matches) { running = true; last = performance.now(); requestAnimationFrame(frame); }
      running = on && !still.matches;
    }).observe(canvas);
  });
})();
