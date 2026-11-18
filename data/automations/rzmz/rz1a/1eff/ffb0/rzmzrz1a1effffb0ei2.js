var me = this;
var ME = document.getElementById(me.UUID);

// Shown once the shared app.ui kit is ready, like Security.
me.uiReady = function(ui) {
  me.ui = ui;
  ME.querySelector('.au-page').style.display = 'flex';
};
