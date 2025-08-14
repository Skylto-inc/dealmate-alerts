const express = require('express');
const cors = require('cors');

const app = express();
const PORT = process.env.PORT || 3002;

app.use(cors());
app.use(express.json());

app.get('/health', (req, res) => {
  res.json({ status: 'healthy', service: 'notification-service', features: ['push_notifications', 'alerts'] });
});

app.post('/notifications/send', (req, res) => {
  res.json({ message: 'Notification sent', service: 'notification-service' });
});

app.get('/notifications/:user_id', (req, res) => {
  res.json({
    notifications: [
      { id: 'notif_1', title: 'New Deal Alert', message: '50% off Laptops!' }
    ],
    service: 'notification-service'
  });
});

app.listen(PORT, () => {
  console.log(`🔔 Notification Service running on port ${PORT}`);
});
